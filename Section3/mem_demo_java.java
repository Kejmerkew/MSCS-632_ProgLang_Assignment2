public class mem_demo_java {
    public static void main(String[] args) {
        // Allocate a big object (array on heap)
        int[] numbers = new int[1000000];
        numbers[0] = 42;

        System.out.println("Created numbers array with first element = " + numbers[0]);

        // Remove the reference to the array
        numbers = null;

        // Suggest garbage collection (not guaranteed to run immediately)
        System.gc();

        System.out.println("Suggested garbage collection.");
    }
}
